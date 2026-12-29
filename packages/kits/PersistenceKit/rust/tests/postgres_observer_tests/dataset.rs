// codechi:test zit
//! Dataset appends emit per-row changes and evict cached rows.

use crate::common::TestDatabase;
use persistence_kit::dataset_store::dataset_table_name;
use persistence_kit::schema::{SchemaDeclaration, TableDeclaration};
use persistence_kit::types::{Column, TypedValue};
use persistence_kit::{EstateCacheConfig, Storage, StorageEvent, StoragePredicate};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;
use super::support::*;

/// G9 (SPEC B-20). A dataset append emits one insert per row on the dataset table,
/// in dataset sort order (ascending by `row_id` bytes), keyed by each row's
/// `row_id`, with `changed_columns` left `None`.
#[test]
fn postgres_dataset_append_rows_emits_per_row_changes() {
    let Some(db) = TestDatabase::from_env("postgres_dataset_append_rows_emits_per_row_changes")
    else {
        return;
    };
    let storage = open_storage(&db, EstateCacheConfig::disabled());
    let datasets = storage.dataset_store().expect("PostgreSQL dataset store");
    let id = Uuid::new_v4();
    datasets
        .create_dataset(id, &dataset_schema(Some("row_id")), &[])
        .expect("create the dataset");

    let table = dataset_table_name(id);
    let rx = storage
        .observer()
        .observe(&table, BTreeSet::from([StorageEvent::Insert]))
        .expect("observe the dataset table");

    let row_ids = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
    let rows: Vec<BTreeMap<String, TypedValue>> = row_ids
        .iter()
        .map(|row_id| dataset_row(*row_id, "v"))
        .collect();
    datasets
        .append_rows(id, &rows)
        .expect("append the three rows");

    let mut expected = row_ids.to_vec();
    expected.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    let got: Vec<Uuid> = (0..3)
        .map(|_| {
            let change = next_change(&rx);
            assert_eq!(change.table, table, "the change names the dataset table");
            assert_eq!(change.event, StorageEvent::Insert, "each change is an insert");
            assert!(change.changed_columns.is_none(), "PostgreSQL dataset inserts must leave changed_columns unknown");
            change.row_key.expect("a dataset insert names its row")
        })
        .collect();
    assert_eq!(
        got, expected,
        "one insert per row, in the dataset sort order"
    );
    assert_no_change(&rx);
}

/// G10. With caching on, a dataset append evicts the cached row it changes. The
/// dataset has no primary key, so the second append may reuse the first row's
/// `row_id`; the keyed read then returns both rows, and a stale cached entry
/// would still return one.
#[test]
fn postgres_dataset_append_rows_evicts_cached_rows() {
    let Some(db) = TestDatabase::from_env("postgres_dataset_append_rows_evicts_cached_rows") else {
        return;
    };
    let storage = open_storage(&db, EstateCacheConfig::new(true, 10_000_000, 2));
    let datasets = storage.dataset_store().expect("PostgreSQL dataset store");
    let id = Uuid::new_v4();
    datasets
        .create_dataset(id, &dataset_schema(None), &[])
        .expect("create the dataset");

    let table = dataset_table_name(id);
    // RowStore decodes through its declared schema, not DatasetStore's private
    // schema cache. Register the existing table's user columns before warming it.
    // CREATE TABLE IF NOT EXISTS preserves DatasetStore's synthetic __ds_pk.
    storage
        .open(&SchemaDeclaration::new(
            KIT_ID,
            1,
            vec![TableDeclaration::new(
                table.clone(),
                dataset_schema(None).columns,
                vec![],
            )],
        ))
        .expect("register the dataset column types for row-store reads");
    let row_id = Uuid::new_v4();
    datasets
        .append_rows(id, &[dataset_row(row_id, "first")])
        .expect("append the first row");

    let by_row_id = StoragePredicate::Eq(
        Column::new(table.as_str(), "row_id"),
        TypedValue::Uuid(row_id),
    );
    let warm = storage
        .row_store()
        .query(&table, Some(&by_row_id), &[], None, None)
        .expect("warm read by row_id");
    assert_eq!(warm.len(), 1, "precondition: the keyed read sees the first row");

    datasets
        .append_rows(id, &[dataset_row(row_id, "second")])
        .expect("append a second row with the same row_id");

    let after = storage
        .row_store()
        .query(&table, Some(&by_row_id), &[], None, None)
        .expect("read by row_id after the append");
    assert_eq!(
        after.len(),
        2,
        "a read after appendRows must see both rows, not the cached one"
    );
    storage
        .close()
        .expect("close the storage: joins its invalidator");
}
