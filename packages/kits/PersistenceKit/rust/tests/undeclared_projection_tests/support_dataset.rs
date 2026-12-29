//! Dataset-route fixtures and checks: the dataset, its refusals, the no-column dataset.

use std::collections::BTreeMap;
use persistence_kit::dataset_store::{dataset_table_name, DatasetSchema};
use persistence_kit::error::StorageError;
use persistence_kit::{Column, ColumnDeclaration, OrderClause, Storage, TypedValue};
use uuid::Uuid;

use crate::common::pairs::PAIRS;
use crate::common::rows::rows;

use super::support::*;
use super::support_asserts::*;

/// The dataset table of this test: `id` and `label`, filled with the two rows.
pub(super) fn create_dataset(storage: &dyn Storage) -> Uuid {
    let id = Uuid::new_v4();
    let datasets = storage.dataset_store().expect("dataset store");
    let schema = DatasetSchema {
        columns: vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("label")],
        primary_key_column: None,
    };
    datasets.create_dataset(id, &schema, &[]).expect("create_dataset");
    datasets.append_rows(id, &rows()).expect("append_rows");
    id
}

/// A dataset read naming `label` and `UNDECLARED` must be the refusal, naming the
/// dataset's backing table.
pub(super) fn assert_dataset_refused(storage: &dyn Storage) {
    let id = create_dataset(storage);
    let datasets = storage.dataset_store().expect("dataset store");
    let columns = ["label".to_owned(), UNDECLARED.to_owned()];
    assert_refused(
        datasets.query_rows(id, None, &[], None, None, Some(&columns)),
        StorageError::UndeclaredColumn { table: dataset_table_name(id), column: UNDECLARED.into() },
    );
}

/// A dataset read naming only `label` returns the `PAIRS` labels in `id` order,
/// each row carrying exactly `label`: the declared `id` it did not name is absent.
pub(super) fn assert_dataset_declared_only(storage: &dyn Storage) {
    let id = create_dataset(storage);
    let datasets = storage.dataset_store().expect("dataset store");
    let order = [OrderClause::ascending(Column::new(dataset_table_name(id), "id"))];
    let got: Vec<BTreeMap<String, TypedValue>> = datasets
        .query_rows(id, None, &order, None, None, Some(&["label".to_owned()]))
        .expect("the declared-only dataset read")
        .into_iter()
        .map(|row| row.values)
        .collect();
    let want: Vec<BTreeMap<String, TypedValue>> = PAIRS
        .iter()
        .map(|(_, label)| BTreeMap::from([("label".to_owned(), TypedValue::Text((*label).to_owned()))]))
        .collect();
    assert_eq!(got, want, "only the named column, in id order");
}

/// Identifier syntax is checked before the dataset is looked up (contract C2): a
/// malformed column name against a dataset that was never created is
/// `InvalidIdentifier`, not the backend's missing-dataset or schema-recovery
/// error.
pub(super) fn assert_malformed_column_refused_before_dataset_lookup(storage: &dyn Storage) {
    let datasets = storage.dataset_store().expect("dataset store");
    let columns = ["bad-name".to_owned()];
    assert_refused(
        datasets.query_rows(Uuid::new_v4(), None, &[], None, None, Some(&columns)),
        StorageError::InvalidIdentifier { name: "bad-name".into() },
    );
}

/// A dataset created with an empty schema, on `storage`.
fn create_empty_dataset(storage: &dyn Storage) -> Uuid {
    let id = Uuid::new_v4();
    let empty = DatasetSchema { columns: vec![], primary_key_column: None };
    storage
        .dataset_store()
        .expect("dataset store")
        .create_dataset(id, &empty, &[])
        .expect("a dataset with no columns is accepted");
    id
}

/// A dataset that declares no columns refuses every projected name with its
/// backing table and that name, never answering as an undeclared table.
pub(super) fn assert_no_column_dataset_refuses_every_name(storage: &dyn Storage) {
    let id = create_empty_dataset(storage);
    let datasets = storage.dataset_store().expect("dataset store");
    for name in ["label", "id"] {
        assert_refused(
            datasets.query_rows(id, None, &[], None, None, Some(&[name.to_owned()])),
            StorageError::UndeclaredColumn { table: dataset_table_name(id), column: name.into() },
        );
    }
}

/// A full read of a dataset that declares no columns, with no column list and
/// with an empty one, is not refused and returns no rows.
pub(super) fn assert_no_column_dataset_full_read_is_not_refused(storage: &dyn Storage) {
    let id = create_empty_dataset(storage);
    let datasets = storage.dataset_store().expect("dataset store");
    let unlisted = datasets.query_rows(id, None, &[], None, None, None).expect("a full read is not refused");
    assert!(unlisted.is_empty(), "no rows: {unlisted:?}");
    let empty_list = datasets
        .query_rows(id, None, &[], None, None, Some(&[]))
        .expect("an empty column list is a full read and is not refused");
    assert!(empty_list.is_empty(), "no rows: {empty_list:?}");
}
