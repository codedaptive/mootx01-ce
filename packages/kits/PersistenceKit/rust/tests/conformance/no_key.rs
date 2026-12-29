//! No-key update and delete fixtures, declared, dataset and undeclared `row_id` tables (K-479, K-536).

use persistence_kit::{ColumnDeclaration, SchemaDeclaration, Storage, StorageEvent, TypedValue};
use persistence_kit::dataset_store::{dataset_table_name, DatasetSchema};
use std::collections::BTreeMap;
use uuid::Uuid;

use super::no_key_support::{
    ROW_ID_R1, ROW_ID_R2, ROW_ID_R3, assert_no_update_or_delete_change, drain_changes,
    expect_change_keys, expect_count, no_key_declared_schema, no_key_name_eq, no_key_row,
    row_id_row, update_and_delete_events,
};
use super::support::Factory;

/// Inserts three rows (name a, a, b), then update of the two `a` rows returns 2,
/// delete of the `b` row returns 1, delete of the two `a` rows returns 2, and the
/// table is empty.
fn no_key_write_fixture(backend: &str, storage: &dyn Storage, table: &str) {
    let rows = storage.row_store();
    for name in ["a", "a", "b"] {
        rows.insert(table, no_key_row(name, "x"))
            .unwrap_or_else(|e| panic!("{backend}: insert into {table}: {e}"));
    }
    let updated = rows
        .update(
            table,
            BTreeMap::from([("v".to_string(), TypedValue::Text("z".to_string()))]),
            &no_key_name_eq(table, "a"),
        )
        .unwrap_or_else(|e| panic!("{backend}: update {table} with no key column: {e}"));
    assert_eq!(updated, 2, "{backend}: update on {table} returns the affected-row count");
    let deleted_b = rows
        .delete(table, &no_key_name_eq(table, "b"))
        .unwrap_or_else(|e| panic!("{backend}: delete from {table} with no key column: {e}"));
    assert_eq!(deleted_b, 1, "{backend}: delete on {table} returns the affected-row count");
    let deleted_a = rows
        .delete(table, &no_key_name_eq(table, "a"))
        .unwrap_or_else(|e| panic!("{backend}: delete from {table} with no key column: {e}"));
    assert_eq!(deleted_a, 2, "{backend}: second delete on {table} returns its count");
    assert_eq!(
        rows.count(table, None).unwrap(),
        0,
        "{backend}: no rows remain in {table}"
    );
}

/// Update and delete on a table with no key column succeed and return the
/// affected-row count (K-479). A table has no key column when it is declared
/// with an empty primary key and no `row_id` column, or when the opened
/// declaration does not name it. Such a table records no update or delete change
/// on every backend (fixture b): a row with no `row_id` has no key for the change
/// to carry, and the write still counts (B-11, S-45, K-557).
///
/// Fixture (a) (K-536) is an undeclared table whose `row_id` is its key. It
/// runs last, after the fixtures above have passed.
pub(super) fn no_key_column_update_and_delete_fixtures(
    backend: &str,
    factory: &Factory,
    supports_undeclared_tables: bool,
) {
    let storage = factory();
    storage.open(&no_key_declared_schema()).expect("open");
    let rx = storage
        .observer()
        .observe("no_key_declared", update_and_delete_events())
        .expect("observe the declared no-key table");
    no_key_write_fixture(backend, &*storage, "no_key_declared");
    assert_no_update_or_delete_change(backend, "no_key_declared", &rx);
    storage.close().unwrap();

    // InMemory keeps datasets outside its row-store table map. Its declared
    // no-key case runs above, but its row store cannot address a dataset table.
    if !supports_undeclared_tables {
        return;
    }

    // SQL backends expose dataset tables to the row store even though the opened
    // declaration does not name them.
    let storage = factory();
    storage
        .open(&SchemaDeclaration::new("ConformanceNoKeyKit", 1, vec![]))
        .expect("open with no declared tables");
    let datasets = storage.dataset_store().expect("dataset store");
    let id = Uuid::new_v4();
    datasets
        .create_dataset(
            id,
            &DatasetSchema {
                columns: vec![ColumnDeclaration::text("name"), ColumnDeclaration::text("v")],
                primary_key_column: None,
            },
            &[],
        )
        .expect("create the dataset table outside the declaration");
    let table = dataset_table_name(id);
    let rx = storage
        .observer()
        .observe(&table, update_and_delete_events())
        .expect("observe the dataset table");
    no_key_write_fixture(backend, &*storage, &table);
    assert_no_update_or_delete_change(backend, &table, &rx);
    storage.close().unwrap();

    undeclared_row_id_update_and_delete_fixture(backend, factory);
}

/// Fixture (a), K-536. A dataset table outside the opened declaration, with a
/// TEXT `row_id` column (UUID text), `name`, `v`, and no primary-key column. Its
/// update and delete changes are keyed by `row_id`, so each change carries the
/// UUID of the row it describes.
///
/// Every check is collected rather than panicked at once, so each expected
/// missing change shows in one run.
fn undeclared_row_id_update_and_delete_fixture(backend: &str, factory: &Factory) {
    let storage = factory();
    storage
        .open(&SchemaDeclaration::new("ConformanceNoKeyKit", 1, vec![]))
        .expect("open with no declared tables");
    let datasets = storage.dataset_store().expect("dataset store");
    let id = Uuid::new_v4();
    datasets
        .create_dataset(
            id,
            &DatasetSchema {
                columns: vec![
                    ColumnDeclaration::text("row_id"),
                    ColumnDeclaration::text("name"),
                    ColumnDeclaration::text("v"),
                ],
                primary_key_column: None,
            },
            &[],
        )
        .expect("create the row_id dataset table outside the declaration");
    let table = dataset_table_name(id);
    datasets
        .append_rows(
            id,
            &[
                row_id_row(ROW_ID_R1, "a"),
                row_id_row(ROW_ID_R2, "a"),
                row_id_row(ROW_ID_R3, "b"),
            ],
        )
        .expect("seed the three rows with append_rows");
    let r1 = Uuid::parse_str(ROW_ID_R1).expect("ROW_ID_R1 is UUID text");
    let r2 = Uuid::parse_str(ROW_ID_R2).expect("ROW_ID_R2 is UUID text");
    let r3 = Uuid::parse_str(ROW_ID_R3).expect("ROW_ID_R3 is UUID text");

    let rx = storage
        .observer()
        .observe(&table, update_and_delete_events())
        .expect("observe the dataset table");
    let rows = storage.row_store();
    let mut failures: Vec<String> = Vec::new();

    let updated = rows.update(
        &table,
        BTreeMap::from([("v".to_string(), TypedValue::Text("z".to_string()))]),
        &no_key_name_eq(&table, "a"),
    );
    expect_count(&mut failures, "update where name = a", updated, 2);
    expect_change_keys(
        &mut failures,
        "update where name = a",
        &drain_changes(&rx),
        StorageEvent::Update,
        &[r1, r2],
    );

    let deleted_b = rows.delete(&table, &no_key_name_eq(&table, "b"));
    expect_count(&mut failures, "delete where name = b", deleted_b, 1);
    expect_change_keys(
        &mut failures,
        "delete where name = b",
        &drain_changes(&rx),
        StorageEvent::Delete,
        &[r3],
    );

    let deleted_a = rows.delete(&table, &no_key_name_eq(&table, "a"));
    expect_count(&mut failures, "delete where name = a", deleted_a, 2);
    expect_change_keys(
        &mut failures,
        "delete where name = a",
        &drain_changes(&rx),
        StorageEvent::Delete,
        &[r1, r2],
    );

    expect_count(&mut failures, "count after the deletes", rows.count(&table, None), 0);
    storage.close().unwrap();
    assert!(
        failures.is_empty(),
        "{backend}: undeclared table with row_id keys (K-536):\n  {}",
        failures.join("\n  ")
    );
}
