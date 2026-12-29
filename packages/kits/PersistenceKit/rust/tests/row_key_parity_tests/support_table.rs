//! The keyless test table: its columns, its open, its rows and predicates.

use persistence_kit::dataset_store::{dataset_table_name, DatasetIndexDeclaration, DatasetSchema};
use persistence_kit::{
    Column, ColumnDeclaration, IndexDeclaration, SchemaDeclaration, Storage, StoragePredicate,
    TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;

use super::support::*;
use super::support_targets::*;
use super::support_report::*;

/// The columns of a table under test: the `row_id` column when there is one, then
/// `name` and `v`, both text. `v` is nullable so an upsert can omit it: the upsert
/// that changes nothing writes the conflict column alone.
pub(super) fn columns(row_id: Option<ColumnDeclaration>) -> Vec<ColumnDeclaration> {
    row_id
        .into_iter()
        .chain([
            ColumnDeclaration::text("name"),
            ColumnDeclaration::text("v").nullable(),
        ])
        .collect()
}

/// Opens `storage` with the table under test and returns its name, or records a
/// failure and returns None. `Declared` opens DECLARED, as `names` names it, with
/// `primaryKey: []`, the given `row_id` column (none omits it) and `indices`, which
/// name that same table. `Undeclared` opens an empty declaration and creates a
/// dataset table outside it, applying the fixture's single-column indices through
/// the dataset API.
pub(super) fn open_table(
    storage: &dyn Storage,
    names: &Names,
    shape: Shape,
    row_id: Option<ColumnDeclaration>,
    indices: Vec<IndexDeclaration>,
    label: &str,
    failures: &mut Vec<String>,
) -> Option<String> {
    match shape {
        Shape::Declared => {
            let name = names.of(DECLARED);
            let table = TableDeclaration::new(name.as_str(), columns(row_id), vec![]);
            let schema = SchemaDeclaration::new(name.as_str(), 1, vec![table]).with_indices(indices);
            ok(failures, &format!("{label}: open"), storage.open(&schema))?;
            Some(name)
        }
        Shape::Undeclared => {
            let empty = SchemaDeclaration::new(KIT, 1, vec![]);
            ok(failures, &format!("{label}: open with no declared tables"), storage.open(&empty))?;
            let datasets = ok(failures, &format!("{label}: dataset store"), storage.dataset_store())?;
            let id = Uuid::new_v4();
            let schema = DatasetSchema {
                columns: columns(row_id),
                primary_key_column: None,
            };
            let indexes: Vec<_> = indices.iter().map(|index| {
                let [column] = index.columns.as_slice() else {
                    panic!("row-key fixtures use single-column dataset indices");
                };
                DatasetIndexDeclaration { column: column.clone(), unique: index.unique }
            }).collect();
            ok(
                failures,
                &format!("{label}: create the undeclared table"),
                datasets.create_dataset(id, &schema, &indexes),
            )?;
            Some(dataset_table_name(id))
        }
    }
}

/// A row with an optional `row_id`, `name` and `v`.
pub(super) fn row(row_id: Option<TypedValue>, name: &str, v: &str) -> BTreeMap<String, TypedValue> {
    let mut values = BTreeMap::from([
        ("name".to_string(), TypedValue::Text(name.to_string())),
        ("v".to_string(), TypedValue::Text(v.to_string())),
    ]);
    if let Some(id) = row_id {
        values.insert("row_id".to_string(), id);
    }
    values
}

/// The update set that changes `v` only.
pub(super) fn set_v(v: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([("v".to_string(), TypedValue::Text(v.to_string()))])
}

/// The predicate `name = name`.
pub(super) fn name_is(table: &str, name: &str) -> StoragePredicate {
    StoragePredicate::Eq(Column::new(table, "name"), TypedValue::Text(name.to_string()))
}
