// codechi:test zit
//! InMemory refuses update and delete on a table it does not hold (K-536).
//!
//! InMemory's row store addresses only the tables of the opened declaration;
//! dataset tables live outside that map. An update or a delete on a table
//! outside it returns an `InvalidQuery` error that names the table, and it
//! records no change. The SQL backends accept the same writes on undeclared
//! dataset tables, so this refusal is the InMemory exception the conformance
//! suite (`conformance::no_key_column_update_and_delete_fixtures`) carves out.

use persistence_kit::dataset_store::{dataset_table_name, DatasetSchema};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    Column, ColumnDeclaration, SchemaDeclaration, Storage, StorageError, StorageEvent,
    StoragePredicate, TableChange, TableDeclaration, TypedValue,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{Receiver, TryRecvError};
use uuid::Uuid;

/// The opened declaration: one table, `items`. Every other table name is undeclared.
fn items_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "InMemoryUndeclaredWriteKit",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("name")],
            vec!["id".to_string()],
        )],
    )
}

fn name_eq(table: &str, name: &str) -> StoragePredicate {
    StoragePredicate::Eq(Column::new(table, "name"), TypedValue::Text(name.to_string()))
}

fn name_set(name: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([("name".to_string(), TypedValue::Text(name.to_string()))])
}

/// Asserts that `outcome` is the refusal InMemory returns for an undeclared table:
/// `InvalidQuery` with exactly `expected_detail`.
fn assert_refused(outcome: Result<usize, StorageError>, expected_detail: &str) {
    match outcome {
        Err(StorageError::InvalidQuery { detail }) => assert_eq!(detail, expected_detail),
        other => panic!("expected InvalidQuery {expected_detail:?}, got {other:?}"),
    }
}

/// Asserts that no change is pending on `rx`.
fn assert_no_change(rx: &Receiver<TableChange>) {
    match rx.try_recv() {
        Err(TryRecvError::Empty) => {}
        other => panic!("a refused write records no change, got {other:?}"),
    }
}

/// Update and delete on a table the store does not hold are refused with
/// `InvalidQuery` naming the table, and record no change. Checked on a name no
/// dataset holds, then on a dataset table, which exists but is outside the
/// row store.
#[test]
fn inmemory_refuses_update_and_delete_on_an_undeclared_table() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    storage.open(&items_schema()).expect("open the items declaration");
    let rows = storage.row_store();

    let missing = "no_such_table";
    let rx_missing = storage
        .observer()
        .observe(missing, BTreeSet::from([StorageEvent::Update, StorageEvent::Delete]))
        .expect("observe the missing name");
    assert_refused(
        rows.update(missing, name_set("z"), &name_eq(missing, "a")),
        "update: table no_such_table not found",
    );
    assert_refused(
        rows.delete(missing, &name_eq(missing, "a")),
        "delete: table no_such_table not found",
    );
    assert_no_change(&rx_missing);

    let datasets = storage.dataset_store().expect("dataset store");
    let id = Uuid::new_v4();
    datasets
        .create_dataset(
            id,
            &DatasetSchema {
                columns: vec![ColumnDeclaration::text("name")],
                primary_key_column: None,
            },
            &[],
        )
        .expect("create a dataset table outside the declaration");
    let table = dataset_table_name(id);
    let rx_dataset = storage
        .observer()
        .observe(&table, BTreeSet::from([StorageEvent::Update, StorageEvent::Delete]))
        .expect("observe the dataset table");
    assert_refused(
        rows.update(&table, name_set("z"), &name_eq(&table, "a")),
        &format!("update: table {table} not found"),
    );
    assert_refused(
        rows.delete(&table, &name_eq(&table, "a")),
        &format!("delete: table {table} not found"),
    );
    assert_no_change(&rx_dataset);

    storage.close().expect("close the storage");
}
